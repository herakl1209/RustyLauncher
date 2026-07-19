use std::{io::ErrorKind, sync::Arc};

use crate::{
    App, Message, accounts::OAuthError, fl, io, modrinth::ModrinthIconCacheError, stylefns::dialog,
    themes, utils::SUB_TITLE_SIZE,
};
use iced::{Element, Font, Length::Fit, widget::text};
use zip::result::ZipError;

// i18n for errors
pub trait Localizable {
    fn localize(&self) -> String;
}

impl Localizable for reqwest::Error {
    fn localize(&self) -> String {
        match self {
            e if e.is_status()
                && let Some(status) = e.status() =>
            {
                fl!("reqwest-error-status", status = status.as_str())
            }
            e if e.is_timeout() => fl!("reqwest-error-timeout"),
            e if e.is_connect() => fl!("reqwest-error-connection", error = e.to_string()),
            e if e.is_body() => fl!("reqwest-error-body", error = e.to_string()),
            e if e.is_decode() => fl!("reqwest-error-decode", error = e.to_string()),
            e => fl!("reqwest-error-generic", error = e.to_string()),
        }
    }
}

impl Localizable for std::io::Error {
    fn localize(&self) -> String {
        match self.kind() {
            ErrorKind::NotFound => fl!("io-error-not-found"),
            ErrorKind::AlreadyExists => fl!("io-error-already-exists"),
            ErrorKind::NotADirectory => fl!("io-error-not-dir"),
            ErrorKind::StorageFull => fl!("io-error-storage-full"),
            ErrorKind::InvalidFilename => fl!("io-error-invalid-filename"),
            ErrorKind::UnexpectedEof => fl!("io-error-unexpected-eof"),
            // what
            ErrorKind::OutOfMemory => fl!("io-error-oom"),
            _ => fl!("io-error-generic", error = self.to_string()),
        }
    }
}

impl Localizable for ZipError {
    fn localize(&self) -> String {
        match self {
            ZipError::Io(io_err) => io_err.localize(),
            ZipError::InvalidArchive(info) => {
                fl!("zip-error-invalid-archive", info = info.to_owned())
            }
            ZipError::UnsupportedArchive(info) => {
                fl!("zip-error-unsupported-archive", info = info.to_owned())
            }
            _ => fl!("zip-error-generic", error = self.to_string()),
        }
    }
}

// dialog error handling
pub enum DialogError {
    Settings(Arc<io::IoError>),
    AccountData(Arc<io::IoError>),
    ModrinthIconCache(Arc<io::IoError>),
    InstanceSettings(Arc<io::IoError>),
    InstanceCreation(Arc<io::IoError>),
    Theme(Arc<themes::ThemeError>),
    Account(Arc<OAuthError>),
    ModrinthIconCacheClear(Arc<ModrinthIconCacheError>),
}

impl DialogError {
    pub fn view(&self, mono_font: Font) -> Element<'_, Message> {
        text(match self {
            Self::Settings(e)
            | Self::AccountData(e)
            | Self::ModrinthIconCache(e)
            | Self::InstanceSettings(e)
            | Self::InstanceCreation(e) => e.to_string(),
            Self::Theme(e) => e.to_string(),
            Self::Account(e) => e.to_string(),
            Self::ModrinthIconCacheClear(e) => e.to_string(),
        })
        .font(mono_font)
        .size(SUB_TITLE_SIZE)
        .ellipsis(text::Ellipsis::End)
        .height(Fit.max(250))
        .into()
    }

    pub fn title(&self) -> String {
        match self {
            Self::Settings(_) => fl!("dialog-error-settings-title"),
            Self::AccountData(_) => fl!("dialog-error-account-store-title"),
            Self::ModrinthIconCache(_) => fl!("dialog-error-modrinth-icon-cache-title"),
            Self::Theme(_) => fl!("dialog-error-themes-title"),
            Self::InstanceSettings(_) => fl!("dialog-error-inst-settings-title"),
            Self::InstanceCreation(_) => fl!("dialog-error-inst-creation-title"),
            Self::Account(_) => fl!("dialog-error-account-title"),
            Self::ModrinthIconCacheClear(_) => fl!("dialog-error-modrinth-icon-cache-clear-title"),
        }
    }
}

impl App {
    pub(crate) fn view_dialog_errors<'a>(
        &'a self,
        base: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let Some(error) = self.dialog_errors.first() else {
            return base.into();
        };

        dialog(true, base, error.view(self.monospace_font()))
            .title(error.title())
            .push_button(iced_dialog::button("OK", Message::DismissDialogError))
            .max_height(300)
            .width(350)
            .into()
    }
}
