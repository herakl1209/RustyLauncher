use iced::Task;
use iced_toaster::{error_toast, info_toast, success_toast};

use crate::{
    App, Message,
    types::{Log4R, LoggingPopup},
};

impl App {
    pub(crate) fn log4r_message_handler(&mut self, msg: Log4R) -> Task<Message> {
        match msg {
            Log4R::Forging(line) => {
                self.log4r_popup.push(line);
            }
            Log4R::ForgingError(err) => {
                // oh no, fatal error!

                self.log4r_popup = LoggingPopup::new();

                tracing::error!(?err, "failed to apply forge patches");
                self.toaster
                    .push(error_toast!(t!("download_msg.forge_fail", err = err)));
            }
            Log4R::ForgingEnd(forge_version) => {
                if let Some(path) = self.log4r_popup.target_instance.take() {
                    self.update_cached_instance(&path, |c| {
                        c.metadata.loader_version = Some(forge_version);
                        c.metadata.save(&c.path).ok();
                    });
                }

                self.log4r_popup = LoggingPopup::new();
                self.toaster
                    .push(success_toast!(t!("download_msg.forge_success")));
            }
            Log4R::Details(toggle) => self.log4r_popup.detailed = toggle,
            Log4R::Cancel => {
                let Some(handle) = self.log4r_popup.cancel_handle.take() else {
                    tracing::warn!("tried to cancel logs with no cancel handle");
                    return Task::none();
                };

                if handle.is_aborted() {
                    tracing::warn!("tried to cancel logs when it was already aborted");
                    return Task::none();
                }

                handle.abort();
                self.toaster.push(info_toast!(t!("log4r.cancelled")));
            }
        }
        Task::none()
    }
}
