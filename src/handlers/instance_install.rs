use iced::Task;

use crate::{
    App, Message,
    downloads::DownloadRequest,
    instances::{Instance, Loader, LoaderInstall},
    types::{DownloadPrep, PrepMessage, TranslationKey},
};

impl App {
    pub(crate) fn start_instance_install(&mut self, inst: &Instance) -> Task<Message> {
        let LoaderInstall::Pending { loader, .. } = &inst.metadata.install else {
            tracing::warn!("tried to start install when it wasn't pending???");
            return Task::none();
        };

        let (request, label) = (
            DownloadRequest::Game(inst.clone()),
            TranslationKey::Static("download_prep.version_manifest"),
        );

        let (task, handle) = Task::abortable(Task::done(Message::PrepMessage(PrepMessage::Start(
            request,
        ))));
        self.download_prep = Some(DownloadPrep {
            label,
            cancel: Some(handle),
        });

        task
    }
}
