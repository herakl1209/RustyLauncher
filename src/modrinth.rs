// I'll leave a bit more comments here than usual.

use serde::Deserialize;
use snafu::prelude::*;
use std::collections::HashMap;

use crate::instances::Loader;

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
#[serde(rename_all = "snake_case")]
pub(crate) enum ModrinthProjectType {
    Mod,
    Modpack,
    Resourcepack,
    Shader,
    #[serde(rename = "minecraft_java_server")]
    JavaServer,
}

#[derive(Deserialize)]
pub struct ModrinthCategoryUnit {
    pub name: String,
    pub icon: String, // possibly used later!
    pub project_type: ModrinthProjectType,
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

#[derive(Deserialize)]
pub struct ModrinthFile {
    pub hashes: HashMap<String, String>,
    pub url: String,
    pub size: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModrinthDependencyType {
    Required,
    Incompatible,
    Optional,
    Embedded,
}

#[derive(Deserialize)]
pub struct ModrinthDependency {
    pub project_id: String,
    pub dependency_type: ModrinthDependencyType,
}

#[derive(Deserialize)]
pub struct ModrinthVersion {
    pub version_number: String,
    pub files: Vec<ModrinthFile>,
    pub dependencies: Vec<ModrinthDependency>,
}

/// Fetches a project's versions.
async fn versions(
    id: &str,
    loader: Loader,
    game_version: &str,
) -> ModrinthResult<Vec<ModrinthVersion>> {
    let url = format!(
        "https://api.modrinth.com/v2/project/{}/version?loaders=[%22{}%22]&game_versions=[%22{}%22]&include_changelog=false",
        id,
        loader.to_string(),
        game_version
    );

    Ok(reqwest::get(url)
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(SerializationSnafu)?)
}
