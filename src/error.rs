use std::{io::ErrorKind, sync::Arc};

use crate::{App, Message, fl, io, stylefns::dialog, themes, utils::SUB_TITLE_SIZE};
use iced::{Element, Font, widget::text};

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

// dialog error handling
pub enum DialogError {
    Settings(Arc<io::IoError>),
    AccountData(Arc<io::IoError>),
    Theme(Arc<themes::ThemeError>),
}

impl DialogError {
    pub fn view(&self, mono_font: Font) -> Element<'_, Message> {
        text(match self {
            Self::Settings(e) | Self::AccountData(e) => e.to_string(),
            Self::Theme(e) => e.to_string(),
        })
        .font(mono_font)
        .size(SUB_TITLE_SIZE)
        .ellipsis(text::Ellipsis::End)
        .into()
    }

    pub fn title(&self) -> String {
        match self {
            Self::Settings(_) => fl!("io-startup-error", kind = "settings"),
            Self::AccountData(_) => fl!("io-startup-error", kind = "account-store"),
            Self::Theme(_) => fl!("io-startup-error", kind = "themes"),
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
            .max_height(250)
            .width(350)
            .into()
    }
}
