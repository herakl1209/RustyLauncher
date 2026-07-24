use crate::error::Localizable;
use crate::fl;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum IoError {
    #[error("{}", .0.localize())]
    IoError(#[from] std::io::Error),
    #[error("{}", fl!("json-error", error = .0.to_string()))]
    JsonError(#[from] serde_json::Error),
    #[error("{}", fl!("toml-de-error", error = .0.message()))]
    TomlDeError(#[from] toml::de::Error),
    #[error("{}", fl!("toml-ser-error", error = .0.to_string()))]
    TomlSerError(#[from] toml::ser::Error),
}

pub type IoResult<T> = Result<T, IoError>;

// Loading JSON/TOML files

pub(crate) fn load_json<T: DeserializeOwned>(path: &Path, filename: &str) -> IoResult<T> {
    let file_path = path.join(filename);

    let content = std::fs::read_to_string(&file_path)?;

    let value = serde_json::from_str::<T>(&content)?;

    Ok(value)
}

pub(crate) fn load_toml<T: DeserializeOwned>(path: &Path, filename: &str) -> IoResult<T> {
    let file_path = path.join(filename);

    let content = std::fs::read_to_string(&file_path)?;

    let value = toml::from_str::<T>(&content)?;

    Ok(value)
}

// Saving JSON/TOML files

pub(crate) fn save_json<T: Serialize>(value: &T, path: &Path, filename: &str) -> IoResult<()> {
    let file_path = path.join(filename);

    let json = serde_json::to_string_pretty(value)?;

    std::fs::write(&file_path, json)?;

    Ok(())
}

pub(crate) fn save_toml<T: Serialize>(value: &T, path: &Path, filename: &str) -> IoResult<()> {
    let file_path = path.join(filename);

    let toml = toml::to_string_pretty(value)?;

    std::fs::write(&file_path, toml)?;

    Ok(())
}
