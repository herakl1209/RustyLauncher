// I'll leave a bit more comments here than usual.

use iced::widget::{image, markdown, svg};
use serde::Deserialize;
use snafu::Error;
use snafu::prelude::*;
use std::collections::HashMap;

use crate::fl;
use crate::instances::Loader;

#[derive(Debug, Snafu)]
pub(crate) enum ModrinthError {
    #[snafu(display("network error: {source}"))]
    NetworkError { source: reqwest::Error },
    #[snafu(display("serialization error: {source}"))]
    SerializationError { source: reqwest::Error },
}

impl ModrinthError {
    pub fn prettify(&self, what: &str) -> String {
        fl!(
            "generic-error",
            what = what,
            error = self
                .source()
                .map(|e| e.to_string())
                .unwrap_or_else(|| self.to_string()),
            kind = match self {
                ModrinthError::NetworkError { .. } => "network",
                ModrinthError::SerializationError { .. } => "serialization",
            }
        )
    }
}

type ModrinthResult<T> = Result<T, ModrinthError>;

const CATEGORY_URL: &str = "https://api.modrinth.com/v2/tag/category";

#[derive(Deserialize, PartialEq, Debug, Clone, Eq, Copy, Hash)]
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

fn deserialize_svg<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<svg::Handle>, D::Error> {
    let s = String::deserialize(d)?;
    if s.is_empty() {
        Ok(None)
    } else {
        Ok(Some(svg::Handle::from_memory(s.into_bytes())))
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct ModrinthCategoryUnit {
    pub name: String,
    #[serde(deserialize_with = "deserialize_svg")]
    pub icon: Option<svg::Handle>,
    pub project_type: ModrinthProjectType,
}

/// Fetch Modrinth categories by type.
pub async fn categories(
    project_type: ModrinthProjectType,
    client: &reqwest::Client,
) -> ModrinthResult<Vec<ModrinthCategoryUnit>> {
    let mut category_units: Vec<ModrinthCategoryUnit> = client
        .get(CATEGORY_URL)
        .send()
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
pub async fn versions(
    id: &str,
    loader: Option<Loader>, // not needed for resourcepacks, shaderpacks
    game_version: &str,
    client: &reqwest::Client,
) -> ModrinthResult<Vec<ModrinthVersion>> {
    let mut url = format!(
        "https://api.modrinth.com/v2/project/{}/version?game_versions=[%22{}%22]&include_changelog=false",
        id, game_version
    );

    if let Some(loader) = loader {
        url.push_str(&format!("&loaders=[%22{}%22]", loader));
    }

    Ok(client
        .get(url)
        .send()
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(SerializationSnafu)?)
}

const SEARCH_URL: &str = "https://api.modrinth.com/v2/search";

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthSearchHit {
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub categories: Vec<String>,
    pub downloads: u64,
    pub icon_url: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthSearchResult {
    pub hits: Vec<ModrinthSearchHit>,
    pub total_hits: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModrinthSearchIndex {
    Relevance,
    Downloads,
    Follows,
    Newest,
    Updated,
}

impl std::fmt::Display for ModrinthSearchIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModrinthSearchIndex::Downloads => write!(f, "downloads"),
            ModrinthSearchIndex::Relevance => write!(f, "relevance"),
            ModrinthSearchIndex::Follows => write!(f, "follows"),
            ModrinthSearchIndex::Newest => write!(f, "newest"),
            ModrinthSearchIndex::Updated => write!(f, "updated"),
        }
    }
}

/// Do a search through Modrinth, sorted by `index`.
/// Query (obviously!) dictates the query used, if it is None - the most downloaded mods are returned.
/// Offset is used to tell how many mods we've skipped past, so pagination
pub async fn search(
    query: Option<&str>,
    offset: u32,
    search_amount: u8,
    categories: Vec<ModrinthCategoryUnit>,
    project_type: Option<ModrinthProjectType>,
    loader: Option<Loader>, // lumped in with categories, per modrinth docs
    version: Option<String>,
    index: ModrinthSearchIndex,
    client: &reqwest::Client,
) -> ModrinthResult<ModrinthSearchResult> {
    let mut base_url = format!("{SEARCH_URL}?offset={}&limit={}", offset, search_amount);

    if let Some(query) = query {
        base_url.push_str(&format!("&query={}", query));
    }

    base_url.push_str(&format!("&index={}", index.to_string()));

    let mut facets: Vec<(&str, String)> = Vec::new();

    if let Some(version) = version {
        facets.push(("versions", version));
    }

    for selected_category in categories {
        facets.push(("categories", selected_category.name));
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

    Ok(client
        .get(base_url)
        .send()
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(SerializationSnafu)?)
}

const PROJECT_URL: &str = "https://api.modrinth.com/v2/project";

fn deserialize_markdown<'de, D>(deserializer: D) -> Result<Vec<markdown::Item>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    Ok(markdown::parse(&s).collect())
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModrinthProject {
    pub title: String,
    pub description: String, // short description & title, required for titlecard.
    #[serde(deserialize_with = "deserialize_markdown")]
    pub body: Vec<markdown::Item>, // long Markdown body describing the project
    pub icon_url: String,
}

/// Fetch a Modrinth project by it's ID.
pub async fn fetch_project(
    project_id: &str,
    client: &reqwest::Client,
) -> ModrinthResult<ModrinthProject> {
    Ok(client
        .get(format!("{PROJECT_URL}/{project_id}"))
        .send()
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(NetworkSnafu)?)
}

/// Fetch Icon by URL.
pub async fn fetch_icon(url: &str, client: &reqwest::Client) -> ModrinthResult<image::Handle> {
    let data = client
        .get(url)
        .send()
        .await
        .context(NetworkSnafu)?
        .bytes()
        .await
        .context(NetworkSnafu)?;

    Ok(image::Handle::from_bytes(data))
}
