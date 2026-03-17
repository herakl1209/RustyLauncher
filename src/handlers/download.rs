use std::sync::{Arc, Mutex, atomic::Ordering};

use iced::Task;
use iced_toaster::{error_toast, success_toast};

use crate::{
    App, DownloadMessage, Message,
    downloads::{DownloadProgress, execute_plan},
};

impl App {
    pub(crate) fn download_message_handler(&mut self, msg: DownloadMessage) -> Task<Message> {
        match msg {
            DownloadMessage::Start(plan) => {
                let progress = Arc::new(Mutex::new(DownloadProgress::new()));
                let p = progress.clone();
                self.download_progress = Some(progress);
                self.download_popup_cancel.store(false, Ordering::Relaxed);

                let cancel = self.download_popup_cancel.clone();

                return Task::perform(
                    blocking::unblock(move || execute_plan(plan, p, cancel)),
                    |_| Message::Download(DownloadMessage::Finished),
                );
            }
            DownloadMessage::Tick => (),
            DownloadMessage::Finished => {
                if let Some(ref progress) = self.download_progress {
                    let p = progress.lock().unwrap();
                    if p.failed.is_empty() {
                        self.toaster.push(success_toast!("Downloads complete!"));
                    } else {
                        self.toaster.push(error_toast!(format!(
                            "{} files failed to download, check logs!",
                            p.failed.len()
                        )));
                    }
                }
                self.download_progress = None;
            }
            DownloadMessage::Cancel => {
                self.download_popup_cancel.store(true, Ordering::Relaxed);
                self.download_progress = None;
            }
        }
        Task::none()
    }
}
