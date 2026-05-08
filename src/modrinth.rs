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

impl std::fmt::Display for ModrinthProjectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModrinthProjectType::Mod => write!(f, "mod"),
            ModrinthProjectType::Modpack => write!(f, "modpack"),
            ModrinthProjectType::Resourcepack => write!(f, "resourcepack"),
            ModrinthProjectType::Shader => write!(f, "shader"),
            ModrinthProjectType::JavaServer => write!(f, "minecraft_java_server"),
        }
    }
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
    pub version_id: Option<String>, // sometimes populated.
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
    loader: Option<Loader>, // not needed for resourcepacks, shaderpacks
    game_version: &str,
) -> ModrinthResult<Vec<ModrinthVersion>> {
    let mut url = format!(
        "https://api.modrinth.com/v2/project/{}/version?game_versions=[%22{}%22]&include_changelog=false",
        id, game_version
    );

    if let Some(loader) = loader {
        url.push_str(&format!("&loaders=[%22{}%22]", loader));
    }

    Ok(reqwest::get(url)
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(SerializationSnafu)?)
}

const SEARCH_URL: &str = "https://api.modrinth.com/v2/search";

#[derive(Deserialize, Debug)]
pub struct ModrinthSearchHit {
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub downloads: u64,
    pub icon_url: String,
    pub color: u64, // this is a color picked based on the icon_url, so used when you don't quite have the icon yet but need to show something. should also be pretty good as a bg
}

#[derive(Deserialize, Debug)]
pub struct ModrinthSearchResult {
    pub hits: Vec<ModrinthSearchHit>,
}

/// Do a search through Modrinth, sorted by downloads.
/// Query (obviously!) dictates the query used, if it is None - the most downloaded mods are returned.
/// Offset is used to tell how many mods we've skipped past, so pagination
async fn search(
    query: Option<&str>,
    offset: u32,
    category: Option<Vec<&str>>,
    project_type: Option<ModrinthProjectType>,
    loader: Option<Loader>, // lumped in with categories, per modrinth docs
    version: &str,
) -> ModrinthResult<ModrinthSearchResult> {
    let mut base_url = format!("{SEARCH_URL}?offset={}", offset);

    if let Some(query) = query {
        base_url.push_str(&format!("&query={}", query));
    }

    let mut facets: Vec<(&str, String)> = vec![("versions", version.to_string())];

    if let Some(categories) = category {
        for selected_category in categories.into_iter() {
            facets.push(("categories", selected_category.to_owned()));
        }
    }

    if let Some(project_type) = project_type {
        facets.push(("project_type", project_type.to_string()))
    };

    if let Some(loader) = loader {
        facets.push(("categories", loader.to_string().to_lowercase()))
    };

    base_url.push_str("&facets=[");

    for (index, (facet, value)) in facets.iter().enumerate() {
        base_url.push_str(&format!("[%22{facet}:{value}%22]"));
        if index != facets.len() - 1 {
            base_url.push_str(",");
        }
    }

    base_url.push_str("]");

    Ok(reqwest::get(base_url)
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(SerializationSnafu)?)
}
