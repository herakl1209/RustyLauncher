use iced::{Task, window};
use iced_toaster::{error_toast, info_toast, success_toast};

use crate::{App, Message, types::Log4R};

impl App {
    pub(crate) fn log4r_message_handler(&mut self, msg: Log4R) -> Task<Message> {
        match msg {
            Log4R::Push(line) => {
                self.log4r_popup.push(line);
            }
            Log4R::ForgingError(err) => {
                // oh no, fatal error!

                tracing::error!(?err, "failed to apply forge patches");
                self.toaster.push(error_toast!(t!(
                    "download_msg.forge_fail",
                    err = format!("{err:#}")
                )));
                return self.close_log_window();
            }
            Log4R::ForgingEnd(forge_version) => {
                if let Some(path) = self.log4r_popup.target_instance.take() {
                    self.update_cached_instance(&path, |c| {
                        c.metadata.loader_version = Some(forge_version);
                        c.metadata.save(&c.path).ok();
                    });
                }

                self.toaster
                    .push(success_toast!(t!("download_msg.forge_success")));
                return self.close_log_window();
            }
            Log4R::MinecraftError(err) => {
                // fatal error

                tracing::error!(?err, "unexpected error in minecraft launch code");
                self.toaster.push(error_toast!(t!(
                    "log4r.minecraft_error",
                    err = format!("{err:#}")
                )));
                return self.close_log_window();
            }
            Log4R::MinecraftEnd => {
                return self.close_log_window();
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

                return self.close_log_window();
            }
        }
        Task::none()
    }

    pub(crate) fn close_log_window(&mut self) -> Task<Message> {
        self.log4r_popup.lines.clear();
        self.log4r_popup.cancel_handle.take().map(|h| h.abort());
        self.log4r_popup.target_instance.take();
        if let Some(id) = self.log_window_id.take() {
            window::close(id)
        } else {
            Task::none()
        }
    }
}
