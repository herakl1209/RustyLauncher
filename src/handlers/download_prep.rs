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
            PrepMessage::Start(inst) => {
                self.download_prep = Some(trs("download_prep.version_manifest"));

                let data_path = self.data_path.clone();
                let cached_vm = self.cached_vm.clone();
                let target = inst.clone();

                return Task::perform(
                    blocking::unblock(move || -> anyhow::Result<(DownloadPlan, VersionDetail)> {
                        let vm = match cached_vm {
                            Some(vm) => vm,
                            None => moyang::fetch_version_manifest()?,
                        };
                        let url = vm
                            .versions
                            .iter()
                            .find(|v| v.id == inst.metadata.version)
                            .map(|v| v.url.clone())
                            .context("Version not found in version manifest")?;

                        let game_dir = inst.path.join(".minecraft");
                        let (plan, detail) =
                            moyang::build_download_plan(&url, &data_path, &game_dir, true)?;

                        // cache version detail
                        let json = serde_json::to_string_pretty(&detail)?;
                        std::fs::write(inst.path.join("version_detail.json"), &json)?;

                        Ok((plan, detail))
                    }),
                    move |result| match result {
                        Ok((plan, _detail)) => {
                            Message::PrepMessage(PrepMessage::Ready { plan, target })
                        }
                        Err(e) => Message::PrepMessage(PrepMessage::Failed(e.to_string())),
                    },
                );
            }
            PrepMessage::Ready { plan, target } => {
                self.download_prep = None;
                return Task::done(Message::Download(DownloadMessage::Start { plan, target }));
            }
            PrepMessage::Failed(e) => {
                self.download_prep = None;
                tracing::error!(?e, "failed to prep version install");
                self.toaster
                    .push(error_toast!(t!("download_prep.failed", err = e)));
            }
        }
        Task::none()
    }
}
