use std::io::ErrorKind;

use crate::fl;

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
