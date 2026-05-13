use ron::ser::PrettyConfig;
use serde::Serialize;
use serde::de::DeserializeOwned;
use snafu::prelude::*;
use std::path::Path;

#[derive(Debug, Snafu)]
pub enum IoError {
    #[snafu(display("error loading file at path {path}: file doesn't exist"))]
    NonexistentFileError { path: String },
    #[snafu(display("io error: {source}"))]
    IoError {
        source: std::io::Error,
        path: String,
    },
    #[snafu(display("JSON parsing error at path {path}: {source}"))]
    JsonError {
        source: serde_json::Error,
        path: String,
    },
    #[snafu(display("RON parsing error at path {path}: {source}"))]
    RonError {
        source: ron::de::SpannedError,
        path: String,
    },
    #[snafu(display("RON serialization error at path {path}: {source}"))]
    RonSerializationError { source: ron::Error, path: String },
}

pub type IoResult<T> = Result<T, IoError>;

// Loading JSON/Ron files

pub(crate) fn load_json<T: DeserializeOwned + Default>(path: &Path, filename: &str) -> IoResult<T> {
    let file_path = path.join(filename);

    ensure!(
        file_path.exists(),
        NonexistentFileSnafu {
            path: file_path.display().to_string()
        }
    );

    // let Ok(content) = std::fs::read_to_string(&file_path) else {
    //     let _ = std::fs::rename(&file_path, path.join(format!("{filename}.bak")));
    //     return (T::default(), LoadResponse::FailedToReadFile);
    // };

    let content = std::fs::read_to_string(&file_path).context(IoSnafu {
        path: file_path.display().to_string(),
    })?;

    // let Ok(val) = serde_json::from_str::<T>(&content) else {
    //     return (T::default(), LoadResponse::FailedToConvert);
    // };

    // (val, LoadResponse::Success)

    let value = serde_json::from_str::<T>(&content).context(JsonSnafu {
        path: file_path.display().to_string(),
    })?;

    Ok(value)
}

pub(crate) fn load_ron<T: DeserializeOwned + Default>(path: &Path, filename: &str) -> IoResult<T> {
    let file_path = path.join(filename);

    ensure!(
        file_path.exists(),
        NonexistentFileSnafu {
            path: file_path.display().to_string()
        }
    );

    let content = std::fs::read_to_string(&file_path).context(IoSnafu {
        path: file_path.display().to_string(),
    })?;

    let value = ron::from_str::<T>(&content).context(RonSnafu {
        path: file_path.display().to_string(),
    })?;

    Ok(value)
}

// Saving JSON/Ron files

pub(crate) fn save_json<T: Serialize>(value: &T, path: &Path, filename: &str) -> IoResult<()> {
    let file_path = path.join(filename);

    let json = serde_json::to_string_pretty(value).context(JsonSnafu {
        path: file_path.display().to_string(),
    })?;
    std::fs::write(&file_path, json).context(IoSnafu {
        path: file_path.display().to_string(),
    })?;

    Ok(())
}

pub(crate) fn save_ron<T: Serialize>(value: &T, path: &Path, filename: &str) -> IoResult<()> {
    let file_path = path.join(filename);

    let ron = ron::ser::to_string_pretty(value, PrettyConfig::default()).context(
        RonSerializationSnafu {
            path: file_path.display().to_string(),
        },
    )?;
    std::fs::write(&file_path, ron).context(IoSnafu {
        path: file_path.display().to_string(),
    })?;
    Ok(())
}

// // turns load response into a helpful error message :D
// pub(crate) fn match_load_response(response: LoadResponse, filename: &str) -> Option<String> {
//     match response {
//         LoadResponse::Success => None,
//         LoadResponse::FailedToConvert => Some(fl!("io-conversion", file = filename)),
//         LoadResponse::FileDoesNotExist => None,
//         LoadResponse::FailedToReadFile => Some(fl!("io-read", file = filename)),
//     }
// }
