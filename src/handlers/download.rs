use std::collections::HashMap;

use crate::{
    App, Message,
    download_streamer::{
        DownloadFailure, DownloadPlan, DownloadProgress, DownloadProgressMessage, DownloadRequest,
        execute_plan,
    },
    fl,
    instances::InstanceModrinthItem,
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
                let progress = DownloadProgress::new(request);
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
            DownloadMessage::Finished => {
                let Some(progress) = self.download_progress.take() else {
                    return Task::none();
                };

                self.download_cancel = None;

                if progress.failed.len() > 0 {
                    self.download_error_popup.open = true;
                    self.download_error_popup.failures = progress.failed;
                    return Task::none();
                };

                let task = match progress.request {
                    DownloadRequest::Game(inst) => {
                        self.update_cached_instance(&inst.path, |c| {
                            c.metadata.install = c.metadata.install.finish_download();
                            c.metadata.save(&c.path)
                        });

                        Task::perform(
                            async {
                                tokio::task::spawn_blocking(|| find_all_javas())
                                    .await
                                    .unwrap()
                            },
                            Message::JavasRefreshed,
                        )
                    }
                    DownloadRequest::Modrinth {
                        base_path,
                        versions,
                        ..
                    } => {
                        self.update_cached_instance(&base_path, move |c| {
                            let generated_metadata: HashMap<String, InstanceModrinthItem> =
                                versions
                                    .into_iter()
                                    .map(|v| {
                                        (
                                            v.project_id,
                                            InstanceModrinthItem {
                                                version_id: v.id,
                                                filename: v
                                                    .files
                                                    .first()
                                                    .map(|v| v.filename.clone())
                                                    .unwrap_or(String::new()),
                                            },
                                        )
                                    })
                                    .collect();

                            c.rinth_meta.0.extend(generated_metadata);
                            c.rinth_meta.save(&c.path)
                        });
                        Task::none()
                    }
                    DownloadRequest::Injector => Task::none(),
                };

                self.toaster
                    .push(success_toast!(fl!("download-toast-success")));

                return task;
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
            DownloadProgressMessage::SizeCalculated(files) => {
                progress.files_total = files;
            }
            DownloadProgressMessage::FileDownloaded => progress.files_done += 1,
            DownloadProgressMessage::FileFailed { url, error } => {
                progress.failed.push(DownloadFailure { url, error })
            }
        }
        Task::none()
    }
}
