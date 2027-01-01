pub mod argument_presets;
pub mod change_profile_name;
pub mod downloading;
pub mod error;
pub mod http_cache_clearing;
pub mod java_picker;
pub mod kill_profile;
pub mod minecraft_logs_upload;
pub mod modrinth_link;
pub mod move_profile_to_trash;
pub mod oauth;
pub mod offline_account_creation;
pub mod profile_creation;
pub mod skin_viewer;
pub mod update_check;

use std::collections::VecDeque;

pub use argument_presets::ArgumentPresets;
pub use change_profile_name::ChangeProfileName;
use iced::widget::markdown;
pub use java_picker::JavaPicker;
pub use oauth::OAuth;
pub use offline_account_creation::OfflineAccountCreation;
pub use profile_creation::ProfileCreation;
use sweeten::widget::list;
pub use update_check::UpdateCheck;
use uuid::Uuid;

use crate::{
    accounts::Account,
    download_streamer::DownloadFailure,
    error::Error,
    profiles::{Loader, LoaderInstall},
};

pub enum Modal {
    ProfileCreation(ProfileCreation),
    ChangeProfileName(ChangeProfileName),
    OfflineAccountCreation(OfflineAccountCreation),
    JavaPicker(JavaPicker),
    ModrinthLink(markdown::Uri),
    Error {
        title: error::ErrorTitle,
        error: Error,
    },
    MinecraftLogsUpload(Option<String>),
    OAuth(oauth::OAuth),
    PreparingForDownload(downloading::PrepTitle),
    Downloading,
    DownloadErrors(list::Content<DownloadFailure>),
    ArgumentPresets(ArgumentPresets),
    SkinViewer(Uuid),
    HttpCacheClearing,
    KillProfile(usize),
    UpdateCheck(UpdateCheck),
    MoveProfileToTrash(usize),
}

#[derive(Debug, Clone)]
pub enum Message {
    ProfileCreation(profile_creation::Message),
    ChangeProfileName(change_profile_name::Message),
    OfflineAccountCreation(offline_account_creation::Message),
    JavaPicker(java_picker::Message),
    ModrinthLink(modrinth_link::Message),
    MinecraftLogsUpload(minecraft_logs_upload::Message),
    OAuth(oauth::Message),
    ArgumentPresets(argument_presets::Message),
    KillProfile(kill_profile::Message),
    UpdateCheck(update_check::Message),
    MoveProfileToTrash(move_profile_to_trash::Message),
    Close,
}

pub enum Instruction {
    Close,
    CreateProfile {
        name: String,
        install: LoaderInstall,
        version: String,
    },
    RetryMinecraftVersions,
    LoadVersionCache(Loader),
    CreateOfflineAccount(Account),
    AddArguments(String),
    ChangeProfileName,
    CopyLogLink,
    RefreshJavaInstallations,
    RefreshJavaProducts,
    DownloadJavaComponent(String),
    KillProfile,
    MoveProfileToTrash,
    UpdateContent,
}

#[derive(Default)]
pub struct ModalQueue(VecDeque<Modal>);

impl ModalQueue {
    pub fn push(&mut self, modal: Modal) {
        self.0.push_back(modal);
    }

    pub fn next(&mut self) -> Option<Modal> {
        self.0.pop_front()
    }
}
