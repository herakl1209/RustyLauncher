use crate::error::Localizable;
use crate::fl;
use serde::Serialize;
use serde::de::DeserializeOwned;
use snafu::prelude::*;
use std::path::Path;

#[derive(Debug, Snafu)]
pub enum IoError {
    #[snafu(display("{}", source.localize()))]
    #[snafu(visibility(pub))]
    IoError { source: std::io::Error },
    #[snafu(display("{}", fl!("json-error", error = source.to_string())))]
    JsonError { source: serde_json::Error },
    #[snafu(display("{}", fl!("toml-de-error", error = source.message())))]
    TomlDeError { source: toml::de::Error },
    #[snafu(display("{}", fl!("toml-ser-error", error = source.to_string())))]
    TomlSerError { source: toml::ser::Error },
}

pub type IoResult<T> = Result<T, IoError>;

// Loading JSON/TOML files

pub(crate) fn load_json<T: DeserializeOwned>(path: &Path, filename: &str) -> IoResult<T> {
    let file_path = path.join(filename);

    let content = std::fs::read_to_string(&file_path).context(IoSnafu)?;

    let value = serde_json::from_str::<T>(&content).context(JsonSnafu)?;

    Ok(value)
}

pub(crate) fn load_toml<T: DeserializeOwned>(path: &Path, filename: &str) -> IoResult<T> {
    let file_path = path.join(filename);

    let content = std::fs::read_to_string(&file_path).context(IoSnafu)?;

    let value = toml::from_str::<T>(&content).context(TomlDeSnafu)?;

    Ok(value)
}

// Saving JSON/TOML files

pub(crate) fn save_json<T: Serialize>(value: &T, path: &Path, filename: &str) -> IoResult<()> {
    let file_path = path.join(filename);

    let json = serde_json::to_string_pretty(value).context(JsonSnafu)?;

    std::fs::write(&file_path, json).context(IoSnafu)?;

    Ok(())
}

pub(crate) fn save_toml<T: Serialize>(value: &T, path: &Path, filename: &str) -> IoResult<()> {
    let file_path = path.join(filename);

    let toml = toml::to_string_pretty(value).context(TomlSerSnafu)?;

    std::fs::write(&file_path, toml).context(IoSnafu)?;

    Ok(())
}
