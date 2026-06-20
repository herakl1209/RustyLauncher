use crate::error::Localizable;
use crate::fl;
use ron::ser::PrettyConfig;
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
    #[snafu(display("{}", fl!("ron-error", error = source.to_string())))]
    RonSpannedError { source: ron::de::SpannedError },
    #[snafu(display("{}", fl!("ron-ser-error", error = source.to_string())))]
    RonError { source: ron::Error },
}

pub type IoResult<T> = Result<T, IoError>;

// Loading JSON/Ron files

pub(crate) fn load_json<T: DeserializeOwned>(path: &Path, filename: &str) -> IoResult<T> {
    let file_path = path.join(filename);

    let content = std::fs::read_to_string(&file_path).context(IoSnafu)?;

    let value = serde_json::from_str::<T>(&content).context(JsonSnafu)?;

    Ok(value)
}

pub(crate) fn load_ron<T: DeserializeOwned>(path: &Path, filename: &str) -> IoResult<T> {
    let file_path = path.join(filename);

    let content = std::fs::read_to_string(&file_path).context(IoSnafu)?;

    let value = ron::from_str::<T>(&content).context(RonSpannedSnafu)?;

    Ok(value)
}

// Saving JSON/Ron files

pub(crate) fn save_json<T: Serialize>(value: &T, path: &Path, filename: &str) -> IoResult<()> {
    let file_path = path.join(filename);

    let json = serde_json::to_string_pretty(value).context(JsonSnafu)?;

    std::fs::write(&file_path, json).context(IoSnafu)?;

    Ok(())
}

pub(crate) fn save_ron<T: Serialize>(value: &T, path: &Path, filename: &str) -> IoResult<()> {
    let file_path = path.join(filename);

    let ron = ron::ser::to_string_pretty(value, PrettyConfig::default()).context(RonSnafu)?;

    std::fs::write(&file_path, ron).context(IoSnafu)?;

    Ok(())
}
