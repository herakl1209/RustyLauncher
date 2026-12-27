use std::{io::ErrorKind, sync::Arc, time::SystemTimeError};

use crate::fl;
use thiserror::Error;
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

#[derive(Error, Debug, Clone)]
pub enum Error {
    #[error("{}", .0.localize())]
    RequestFailed(Arc<reqwest::Error>),
    #[error("{}", .0.localize())]
    IOFailed(Arc<std::io::Error>),
    #[error("{}", fl!("json-error", error = .0.to_string()))]
    InvalidJson(Arc<serde_json::Error>),
    #[error("{}", fl!("toml-de-error", error = .0.message()))]
    InvalidToml(Arc<toml::de::Error>),
    #[error("{}", fl!("toml-ser-error", error = .0.to_string()))]
    ImpossibleToml(Arc<toml::ser::Error>),
    #[error("{}", .0.localize())]
    ZipUnpackFailed(Arc<ZipError>),
    #[error("{}", fl!("join-paths-error", error = .0.to_string()))]
    JoinPathsFailed(Arc<std::env::JoinPathsError>),
    #[error("{}", fl!("image-operation-error", error = .0.to_string()))]
    ImageOperationFailed(Arc<image::ImageError>),
    #[error("{}", fl!("http-date-error", error = .0.to_string()))]
    HttpDateParseFailed(Arc<httpdate::Error>),
    #[error("{}", fl!("system-time-error", error = .0.to_string()))]
    SystemTimeError(Arc<SystemTimeError>),
    #[error("{}", fl!("move-to-trash-error", error = .0.to_string()))]
    FailedToMoveToTrash(Arc<trash::Error>),
    #[error("{}", fl!("tokio-join-error", error = .0.to_string()))]
    TokioJoinFailed(Arc<tokio::task::JoinError>),
    #[error("url parse error: {}", .0.to_string())]
    UrlParseFailed(Arc<oauth2::url::ParseError>),
    #[error("token request failed: {}", .0.to_string())]
    TokenRequestFailed(
        Arc<
            oauth2::RequestTokenError<
                oauth2::HttpClientError<reqwest::Error>,
                oauth2::basic::BasicErrorResponse,
            >,
        >,
    ),
    #[error("untyped error: {}", .0.to_string())]
    Anyhow(Arc<anyhow::Error>),
    #[error("{0}")]
    Whatever(String), // for error messages that are so rare but could occur
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::RequestFailed(Arc::new(error))
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::IOFailed(Arc::new(error))
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::InvalidJson(Arc::new(error))
    }
}

impl From<toml::de::Error> for Error {
    fn from(error: toml::de::Error) -> Self {
        Self::InvalidToml(Arc::new(error))
    }
}

impl From<toml::ser::Error> for Error {
    fn from(error: toml::ser::Error) -> Self {
        Self::ImpossibleToml(Arc::new(error))
    }
}

impl From<ZipError> for Error {
    fn from(error: ZipError) -> Self {
        Self::ZipUnpackFailed(Arc::new(error))
    }
}

impl From<std::env::JoinPathsError> for Error {
    fn from(error: std::env::JoinPathsError) -> Self {
        Self::JoinPathsFailed(Arc::new(error))
    }
}

impl From<image::ImageError> for Error {
    fn from(error: image::ImageError) -> Self {
        Self::ImageOperationFailed(Arc::new(error))
    }
}

impl From<httpdate::Error> for Error {
    fn from(error: httpdate::Error) -> Self {
        Self::HttpDateParseFailed(Arc::new(error))
    }
}

impl From<SystemTimeError> for Error {
    fn from(error: SystemTimeError) -> Self {
        Self::SystemTimeError(Arc::new(error))
    }
}

impl From<trash::Error> for Error {
    fn from(error: trash::Error) -> Self {
        Self::FailedToMoveToTrash(Arc::new(error))
    }
}

impl From<tokio::task::JoinError> for Error {
    fn from(error: tokio::task::JoinError) -> Self {
        Self::TokioJoinFailed(Arc::new(error))
    }
}

impl From<oauth2::url::ParseError> for Error {
    fn from(error: oauth2::url::ParseError) -> Self {
        Self::UrlParseFailed(Arc::new(error))
    }
}

impl
    From<
        oauth2::RequestTokenError<
            oauth2::HttpClientError<reqwest::Error>,
            oauth2::basic::BasicErrorResponse,
        >,
    > for Error
{
    fn from(
        error: oauth2::RequestTokenError<
            oauth2::HttpClientError<reqwest::Error>,
            oauth2::basic::BasicErrorResponse,
        >,
    ) -> Self {
        Self::TokenRequestFailed(Arc::new(error))
    }
}

impl From<anyhow::Error> for Error {
    fn from(error: anyhow::Error) -> Self {
        Self::Anyhow(Arc::new(error))
    }
}
