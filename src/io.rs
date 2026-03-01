use crate::settings::LoadResponse;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::Path;

// Loading TOML/json files
pub(crate) fn load_toml<T: DeserializeOwned + Default>(
    path: &Path,
    filename: &str,
) -> (T, LoadResponse) {
    let file_path = path.join(filename);

    if !file_path.exists() {
        return (T::default(), LoadResponse::FileDoesNotExist);
    }

    let Ok(content) = std::fs::read_to_string(&file_path) else {
        let _ = std::fs::rename(&file_path, path.join(format!("{filename}.bak")));
        return (T::default(), LoadResponse::FailedToReadFile);
    };

    let Ok(val) = toml::from_str::<T>(&content) else {
        return (T::default(), LoadResponse::FailedToConvert);
    };

    (val, LoadResponse::Success)
}

pub(crate) fn load_json<T: DeserializeOwned + Default>(
    path: &Path,
    filename: &str,
) -> (T, LoadResponse) {
    let file_path = path.join(filename);

    if !file_path.exists() {
        return (T::default(), LoadResponse::FileDoesNotExist);
    }

    let Ok(content) = std::fs::read_to_string(&file_path) else {
        let _ = std::fs::rename(&file_path, path.join(format!("{filename}.bak")));
        return (T::default(), LoadResponse::FailedToReadFile);
    };

    let Ok(val) = serde_json::from_str::<T>(&content) else {
        return (T::default(), LoadResponse::FailedToConvert);
    };

    (val, LoadResponse::Success)
}

// Saving TOML/json files
pub(crate) fn save_toml<T: Serialize>(
    value: &T,
    path: &Path,
    filename: &str,
) -> anyhow::Result<()> {
    let file_path = path.join(filename);

    let toml_str = toml::to_string_pretty(value)?;
    std::fs::write(file_path, toml_str)?;

    Ok(())
}

pub(crate) fn save_json<T: Serialize>(
    value: &T,
    path: &Path,
    filename: &str,
) -> anyhow::Result<()> {
    let file_path = path.join(filename);

    let json = serde_json::to_string_pretty(value)?;
    std::fs::write(file_path, json)?;
    Ok(())
}

// turns load response into a helpful error message :D
pub(crate) fn match_load_response(response: LoadResponse, filename: &str) -> Option<String> {
    match response {
        LoadResponse::Success => None,
        LoadResponse::FailedToConvert => Some(format!(
            "Internal error: Failed to turn {filename} from String to JSON/TOML!"
        )),
        LoadResponse::FailedToDecrypt => {
            Some(format!("Internal error: Failed to decrypt {filename}!"))
        }
        LoadResponse::FileDoesNotExist => None,
        LoadResponse::FailedToReadFile => {
            Some(format!("Internal error: Failed to read {filename}!"))
        }
    }
}
