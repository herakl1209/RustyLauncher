// I'll leave a bit more comments here than usual.

use serde::Deserialize;
use snafu::prelude::*;

#[derive(Debug, Snafu)]
pub(crate) enum ModrinthError {
    #[snafu(display("network error: {source}"))]
    NetworkError { source: reqwest::Error },
    #[snafu(display("serialization error: {source}"))]
    SerializationError { source: reqwest::Error },
}

type ModrinthResult<T> = Result<T, ModrinthError>;

const CATEGORY_URL: &str = "https://api.modrinth.com/v2/tag/category";

#[derive(Deserialize, PartialEq)]
pub(crate) enum ModrinthProjectType {
    #[serde(rename = "mod")]
    Mod,
    #[serde(rename = "modpack")]
    Modpack,
    #[serde(rename = "resourcepack")]
    Resourcepack,
    #[serde(rename = "shader")]
    Shader,
    #[serde(rename = "minecraft_java_server")]
    JavaServer,
}

#[derive(Deserialize)]
struct ModrinthCategoryUnit {
    name: String,
    icon: String, // possibly used later!
    project_type: ModrinthProjectType,
}

/// Fetch Modrinth categories by type.
async fn categories(
    project_type: ModrinthProjectType,
) -> ModrinthResult<Vec<ModrinthCategoryUnit>> {
    let mut category_units: Vec<ModrinthCategoryUnit> = reqwest::get(CATEGORY_URL)
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(SerializationSnafu)?;

    category_units.retain(|a| a.project_type == project_type);

    Ok(category_units)
}
