use iced::widget;
use serde::{Deserialize, Serialize};

use crate::{download_streamer, instances::Loader};
use std::path::Path;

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
pub async fn categories(client: &reqwest::Client) -> reqwest::Result<Vec<ModrinthCategoryUnit>> {
    client
        .get(CATEGORY_URL)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthFileHashes {
    pub sha512: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthFile {
    pub hashes: ModrinthFileHashes,
    pub url: String,
    pub filename: String,
    pub primary: bool,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ModrinthDependencyType {
    Required,
    Incompatible,
    Optional,
    Embedded,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthDependency {
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub file_name: Option<String>,
    pub dependency_type: ModrinthDependencyType,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ModrinthVersionType {
    Release,
    Beta,
    Alpha,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthVersion {
    pub id: String,
    pub project_id: String,
    pub version_number: String,
    pub name: String,
    pub version_type: ModrinthVersionType,
    pub files: Vec<ModrinthFile>,
    pub dependencies: Vec<ModrinthDependency>,
}

impl std::fmt::Display for ModrinthVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.version_number.fmt(f)
    }
}

impl ModrinthVersion {
    pub fn primary_file(&self) -> Option<&ModrinthFile> {
        self.files
            .iter()
            .find(|f| f.primary)
            .or_else(|| self.files.first())
    }
}

#[derive(Serialize)]
struct ProjectVersionQuery {
    loaders: Option<String>,
    game_versions: Option<String>,
    include_changelog: bool,
}

/// Fetches a project's versions.
pub async fn fetch_versions(
    id: &str,
    loader: Option<Loader>,       // not needed for resourcepacks, shaderpacks
    game_version: Option<String>, // when the user clicks "show unsupported" this shall be None
    client: &reqwest::Client,
) -> reqwest::Result<Vec<ModrinthVersion>> {
    let url = format!("https://api.modrinth.com/v2/project/{}/version", id);

    let query = ProjectVersionQuery {
        loaders: loader
            .map(|l| serde_json::to_string(&vec![l.to_string().to_lowercase()]).unwrap()),
        game_versions: game_version.map(|v| serde_json::to_string(&vec![v]).unwrap()),
        include_changelog: false,
    };

    client
        .get(url)
        .query(&query)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

const SEARCH_URL: &str = "https://api.modrinth.com/v2/search";

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthSearchHit {
    pub project_id: String,
    pub title: String,
    pub author: String,
    pub description: String,
    pub categories: Vec<String>,
    pub downloads: u64,
    pub follows: u64,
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
) -> reqwest::Result<ModrinthSearchResult> {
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

    client
        .get(SEARCH_URL)
        .query(&query)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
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
) -> reqwest::Result<ModrinthProject> {
    client
        .get(format!("{PROJECT_URL}/{project_id}"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

/// Turn a Vec<ModrinthVersion> into a batch.
pub fn versions_to_batch(
    versions: &[ModrinthVersion],
    base_path: &Path,
) -> download_streamer::Batch {
    download_streamer::Batch {
        entries: versions
            .iter()
            .flat_map(|version| {
                if let Some(file) = version.primary_file() {
                    Some(download_streamer::DownloadEntry {
                        url: file.url.clone(),
                        path: base_path.join(&file.filename),
                        checksum: Some(download_streamer::Checksum::Sha512(
                            file.hashes.sha512.clone(),
                        )),
                        executable: false,
                    })
                } else {
                    spdlog::warn!(
                        "modrinth version id {} has no primary version nor first version. skipping",
                        version.id
                    );
                    None
                }
            })
            .collect(),
    }
}

#[derive(Debug, Clone)]
pub enum ModrinthCachedIcon {
    Image(widget::image::Handle),
    Svg(widget::svg::Handle),
}

/// Fetch Icon by URL.
pub async fn fetch_icon(
    url: &str,
    client: &reqwest::Client,
    cache_dir: &Path,
) -> reqwest::Result<ModrinthCachedIcon> {
    let request = client.get(url).send().await?;
    let headers = request.headers().clone();

    // Could we have used the Content-Type header here? Yes. But for some reason it's inaccurate in some cases
    if let Some(etag) = headers.get("etag").and_then(|v| v.to_str().ok())
        && let Some(file_extension) = url.split('.').last()
    {
        // widget::image::Handle::from_path automatically detects the extension from the file's
        // data now! Thanks hecrj!
        let cached_path = cache_dir.join(format!("{}", etag.trim_matches('"')));

        if !cached_path.exists() {
            let data = request.bytes().await?;
            std::fs::write(&cached_path, data).expect("oh noes");
        };

        return Ok(if file_extension == "svg" {
            ModrinthCachedIcon::Svg(widget::svg::Handle::from_path(cached_path))
        } else {
            ModrinthCachedIcon::Image(widget::image::Handle::from_path(cached_path))
        });
    }

    // this shouldn't really happen, so just attempt to fetch bytes and return as an image
    spdlog::warn!("etag/file_extension doesn't exist on url: {url}. downloading raw data...");

    let bytes = request.bytes().await?;
    Ok(ModrinthCachedIcon::Image(
        widget::image::Handle::from_bytes(bytes),
    ))
}
