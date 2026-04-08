use iced::{Task, window};
use iced_toaster::info_toast;

use crate::{App, Message, types::Log4R};

impl App {
    pub(crate) fn log4r_message_handler(&mut self, msg: Log4R) -> Task<Message> {
        match msg {
            Log4R::Push(line) => {
                self.log4r_popup.push(line);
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
        if let Some(h) = self.log4r_popup.cancel_handle.take() {
            h.abort()
        }
        self.log4r_popup.target_instance.take();
        if let Some(id) = self.log_window_id.take() {
            window::close(id)
        } else {
            Task::none()
        }
    }
}
