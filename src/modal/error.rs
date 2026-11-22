use super::Message;
use crate::{
    error::Error,
    fl,
    stylefns::{DIALOG_PADDING, PAGE_SPACING, dialog_title},
};
use iced::{
    Fill, Font,
    Length::Fit,
    Widget,
    widget::{column, right, text},
};
use sweeten::button;

pub enum ErrorTitle {
    FetchSettings,
    FetchAccountData,
    FetchCache,
    LoadThemes,
    SaveProfileSettings,
    SaveProfileMetadata,
    DoRinthDownloadTask,
    CreateProfile,
    AccountAuth,
    BuildDownloadEntries,
    LaunchingProfile,
    MoveToTrash,
}

pub fn view<'a>(
    error_title: &'a ErrorTitle,
    error: &'a Error,
    mono_font: Font,
) -> impl Widget<Message> {
    column![
        dialog_title(match error_title {
            ErrorTitle::FetchSettings => fl!("dialog-error-settings-title"),
            ErrorTitle::FetchAccountData => fl!("dialog-error-account-store-title"),
            ErrorTitle::FetchCache => fl!("dialog-error-cache-title"),
            ErrorTitle::LoadThemes => fl!("dialog-error-themes-title"),
            ErrorTitle::SaveProfileSettings => fl!("dialog-error-inst-settings-title"),
            ErrorTitle::SaveProfileMetadata => fl!("dialog-error-inst-metadata-title"),
            ErrorTitle::DoRinthDownloadTask => fl!("dialog-error-rinth-download-task-title"),
            ErrorTitle::CreateProfile => fl!("dialog-error-inst-creation-title"),
            ErrorTitle::AccountAuth => fl!("dialog-error-account-title"),
            ErrorTitle::BuildDownloadEntries => fl!("dialog-error-download-entries-title"),
            ErrorTitle::LaunchingProfile => fl!("dialog-error-launching-profile-title"),
            ErrorTitle::MoveToTrash => fl!("dialog-error-move-to-trash-title"),
        }),
        text(error.to_string())
            .font(mono_font)
            .ellipsis(text::Ellipsis::End)
            .wrapping(text::Wrapping::WordOrGlyph)
            .height(Fit.max(250))
            .width(Fill),
        right(button("OK").on_press(Message::Close))
    ]
    .padding(DIALOG_PADDING)
    .spacing(PAGE_SPACING)
    .height(Fit.max(350))
    .width(400)
}
