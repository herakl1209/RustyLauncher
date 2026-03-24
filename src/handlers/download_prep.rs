use iced::Task;
use iced_toaster::error_toast;

use crate::{
    App, Message,
    downloads::DownloadPlan,
    moyang::{self, VersionDetail},
    types::{DownloadMessage, PrepMessage},
    utils::trs,
};
use anyhow::Context;

// minecraft download prep, so we dont have to reference the original download stuff 100 times

impl App {
    pub(crate) fn prep_message_handler(&mut self, msg: PrepMessage) -> Task<Message> {
        match msg {
            PrepMessage::Start {
                instance_path,
                version,
            } => {
                self.download_prep = Some(trs("download_prep.version_manifest"));

                let data_path = self.data_path.clone();
                let cached_vm = self.cached_vm.clone();

                return Task::perform(
                    blocking::unblock(move || -> anyhow::Result<(DownloadPlan, VersionDetail)> {
                        let vm = match cached_vm {
                            Some(vm) => vm,
                            None => moyang::fetch_version_manifest()?,
                        };
                        let url = vm
                            .versions
                            .iter()
                            .find(|v| v.id == version)
                            .map(|v| v.url.clone())
                            .context("Version not found in version manifest")?;

                        let game_dir = instance_path.join(".minecraft");
                        let (plan, detail) =
                            moyang::build_download_plan(&url, &data_path, &game_dir, true)?;

                        // cache version detail
                        let json = serde_json::to_string_pretty(&detail)?;
                        std::fs::write(instance_path.join("version_detail.json"), &json)?;

                        Ok((plan, detail))
                    }),
                    |result| match result {
                        Ok((plan, detail)) => {
                            Message::PrepMessage(PrepMessage::Ready(plan, detail))
                        }
                        Err(e) => Message::PrepMessage(PrepMessage::Failed(e.to_string())),
                    },
                );
            }
            PrepMessage::Ready(plan, _detail) => {
                self.download_prep = None;
                return self.download_message_handler(DownloadMessage::Start(plan));
            }
            PrepMessage::Failed(e) => {
                self.download_prep = None;
                tracing::error!(
                    "Failed to do something while trying to start a download for a version... {e}"
                );
                self.toaster
                    .push(error_toast!(t!("download_prep.failed", err = e)));
            }
        }
        Task::none()
    }
}
