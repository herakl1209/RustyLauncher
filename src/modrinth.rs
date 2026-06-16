// I'll leave a bit more comments here than usual.

use iced::widget;
use serde::{Deserialize, Serialize};
use snafu::{ResultExt, prelude::*};
use std::collections::HashMap;

use crate::fl;
use crate::instances::Loader;

#[derive(Debug, Snafu)]
pub(crate) enum ModrinthError {
    #[snafu(display("{}", fl!("generic-error", kind = "network", what = "Modrinth", error = source.to_string())))]
    NetworkError { source: reqwest::Error },
    #[snafu(display("{}", fl!("generic-error", kind = "serialization", what = "Modrinth", error = source.to_string())))]
    SerializationError { source: reqwest::Error },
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
) -> Result<Option<widget::svg::Handle>, D::Error> {
    let s = String::deserialize(d)?;
    if s.is_empty() {
        Ok(None)
    } else {
        Ok(Some(widget::svg::Handle::from_memory(s.into_bytes())))
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct ModrinthCategoryUnit {
    pub name: String,
    #[serde(deserialize_with = "deserialize_svg")]
    pub icon: Option<widget::svg::Handle>,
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

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthFile {
    pub hashes: HashMap<String, String>,
    pub url: String,
    pub filename: String,
    pub size: u64,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum ModrinthDependencyType {
    Required,
    Incompatible,
    Optional,
    Embedded,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthDependency {
    pub project_id: String,
    pub version_id: Option<String>, // sometimes populated.
    pub dependency_type: ModrinthDependencyType,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthVersion {
    pub id: String,
    pub version_number: String,
    pub name: String,
    pub files: Vec<ModrinthFile>,
    pub dependencies: Vec<ModrinthDependency>,
}

impl std::fmt::Display for ModrinthVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.version_number.fmt(f)
    }
}

#[derive(Serialize)]
struct ProjectVersionQuery {
    loaders: String,
    game_versions: String,
    include_changelog: bool,
}

/// Fetches a project's versions.
pub async fn fetch_versions(
    id: &str,
    loader: Option<Loader>,       // not needed for resourcepacks, shaderpacks
    game_version: Option<String>, // when the user clicks "show unsupported" this shall be None
    client: &reqwest::Client,
) -> ModrinthResult<Vec<ModrinthVersion>> {
    let url = format!("https://api.modrinth.com/v2/project/{}/version", id);

    let query = ProjectVersionQuery {
        loaders: serde_json::to_string(
            &loader
                .map(|l| vec![l.to_string().to_lowercase()])
                .unwrap_or(Vec::new()),
        )
        .unwrap(),
        game_versions: serde_json::to_string(&game_version.map(|v| vec![v]).unwrap_or(Vec::new()))
            .unwrap(),
        include_changelog: false,
    };

    Ok(client
        .get(url)
        .query(&query)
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

#[derive(Serialize)]
struct SearchQuery {
    offset: u32,
    limit: u8,
    query: Option<String>,
    index: String,
    facets: String,
}

/// Do a search through Modrinth, sorted by `index`.
/// Query (obviously!) dictates the query used, if it is None - the most downloaded mods are returned.
/// Offset is used to tell how many mods we've skipped past, so pagination
pub async fn search(
    query: Option<String>,
    offset: u32,
    limit: u8,
    categories: Vec<ModrinthCategoryUnit>,
    project_type: Option<ModrinthProjectType>,
    loader: Option<Loader>, // lumped in with categories, per modrinth docs
    version: Option<String>,
    index: ModrinthSearchIndex,
    client: &reqwest::Client,
) -> ModrinthResult<ModrinthSearchResult> {
    let facets: Vec<Vec<String>> = {
        let mut f = Vec::new();
        if let Some(version) = version {
            f.push(vec![format!("versions:{version}")]);
        };
        if let Some(project_type) = project_type {
            f.push(vec![format!("project_type:{project_type}")]);
        };
        if let Some(loader) = loader {
            f.push(vec![format!(
                "categories:{}",
                loader.to_string().to_lowercase()
            )]);
        };
        categories
            .iter()
            .for_each(|c| f.push(vec![format!("categories:{}", c.name)]));
        f
    };

    let serialized_facets = serde_json::to_string(&facets).unwrap(); // pray; ok but this really should never happen

    let query = SearchQuery {
        offset,
        limit,
        query,
        index: index.to_string(),
        facets: serialized_facets,
    };

    Ok(client
        .get(SEARCH_URL)
        .query(&query)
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

fn deserialize_markdown<'de, D>(deserializer: D) -> Result<Vec<widget::markdown::Item>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    Ok(widget::markdown::parse(&s).collect())
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModrinthProject {
    pub title: String,
    pub description: String, // short description & title, required for titlecard.
    #[serde(deserialize_with = "deserialize_markdown")]
    pub body: Vec<widget::markdown::Item>, // long Markdown body describing the project
    pub icon_url: Option<String>,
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
        .context(SerializationSnafu)?)
}

/// Fetch Icon by URL.
pub async fn fetch_icon(
    url: &str,
    client: &reqwest::Client,
) -> ModrinthResult<widget::image::Handle> {
    let data = client
        .get(url)
        .send()
        .await
        .context(NetworkSnafu)?
        .bytes()
        .await
        .context(NetworkSnafu)?;

    Ok(widget::image::Handle::from_bytes(data))
}
