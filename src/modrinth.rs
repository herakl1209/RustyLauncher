use iced::widget;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};
use tokio::{fs::File, io::AsyncReadExt};

use crate::{
    download_streamer::{self, DownloadEntry},
    error::Error,
    instances::Loader,
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

const CATEGORY_URL: &str = "https://api.modrinth.com/v2/tag/category";

#[derive(Deserialize, PartialEq, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum ModrinthProjectType {
    Mod,
    Resourcepack,
    Shader,
    #[serde(untagged)]
    Other(String),
}

impl std::fmt::Display for ModrinthProjectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModrinthProjectType::Mod => write!(f, "mod"),
            ModrinthProjectType::Resourcepack => write!(f, "resourcepack"),
            ModrinthProjectType::Shader => write!(f, "shader"),
            ModrinthProjectType::Other(s) => s.fmt(f),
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
pub struct ModrinthCategory {
    pub name: String,
    #[serde(deserialize_with = "deserialize_svg")]
    pub icon: Option<widget::svg::Handle>,
    pub project_type: ModrinthProjectType,
}

pub async fn categories(client: &reqwest::Client) -> Result<Vec<ModrinthCategory>, Error> {
    Ok(client
        .get(CATEGORY_URL)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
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

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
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

pub async fn fetch_versions(
    id: &str,
    loader: Option<Loader>,       // not needed for resourcepacks, shaderpacks
    game_version: Option<String>, // when the user clicks "show unsupported" this shall be None
    client: &reqwest::Client,
) -> Result<Vec<ModrinthVersion>, Error> {
    let url = format!("https://api.modrinth.com/v2/project/{}/version", id);

    let query = ProjectVersionQuery {
        loaders: loader
            .map(|l| serde_json::to_string(&vec![l.to_string().to_lowercase()]).unwrap()),
        game_versions: game_version.map(|v| serde_json::to_string(&vec![v]).unwrap()),
        include_changelog: false,
    };

    Ok(client
        .get(url)
        .query(&query)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

const SEARCH_URL: &str = "https://api.modrinth.com/v2/search";

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthSearchHit {
    pub project_id: String,
    pub title: String,
    pub author: String,
    pub description: String,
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

impl ModrinthSearchIndex {
    pub const ALL: [ModrinthSearchIndex; 5] = [
        ModrinthSearchIndex::Relevance,
        ModrinthSearchIndex::Downloads,
        ModrinthSearchIndex::Follows,
        ModrinthSearchIndex::Newest,
        ModrinthSearchIndex::Updated,
    ];
}

#[derive(Serialize)]
struct SearchQuery {
    offset: u32,
    limit: u8,
    query: Option<String>,
    index: String,
    facets: String,
}

pub struct SearchConfig {
    pub query: Option<String>,
    pub offset: u32,
    pub limit: u8,
    pub categories: Vec<ModrinthCategory>,
    pub project_type: Option<ModrinthProjectType>,
    pub loader: Option<Loader>,
    pub version: Option<String>,
    pub index: ModrinthSearchIndex,
    pub open_source: bool,
}

pub async fn search(
    config: SearchConfig,
    client: &reqwest::Client,
) -> Result<ModrinthSearchResult, Error> {
    let facets: Vec<Vec<String>> = {
        let mut f = Vec::new();
        if let Some(version) = config.version {
            f.push(vec![format!("versions:{version}")]);
        };
        if let Some(project_type) = config.project_type {
            f.push(vec![format!("project_type:{project_type}")]);
        };
        if let Some(loader) = config.loader {
            f.push(vec![format!(
                "categories:{}",
                loader.to_string().to_lowercase()
            )]);
        };
        if config.open_source {
            f.push(vec![String::from("open_source:true")]);
        }
        config
            .categories
            .iter()
            .for_each(|c| f.push(vec![format!("categories:{}", c.name)]));
        f
    };

    let serialized_facets = serde_json::to_string(&facets).unwrap(); // pray; ok but this really should never happen

    let query = SearchQuery {
        offset: config.offset,
        limit: config.limit,
        query: config.query,
        index: config.index.to_string(),
        facets: serialized_facets,
    };

    Ok(client
        .get(SEARCH_URL)
        .query(&query)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

const PROJECT_URL: &str = "https://api.modrinth.com/v2/project";

#[derive(Debug, Clone, Deserialize)]
pub struct ModrinthProject {
    pub title: String,
    pub description: String, // short description & title, required for titlecard.
    pub body: String,        // long Github-flavored markdown body describing the project
    pub icon_url: Option<String>,
}

pub async fn fetch_project(
    project_id: &str,
    client: &reqwest::Client,
) -> Result<ModrinthProject, Error> {
    Ok(client
        .get(format!("{PROJECT_URL}/{project_id}"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

pub fn versions_to_batch(versions: &[ModrinthVersion], base_path: &Path) -> Vec<DownloadEntry> {
    versions
        .iter()
        .flat_map(|version| {
            if let Some(file) = version.primary_file() {
                Some(download_streamer::DownloadEntry::File {
                    url: file.url.clone(),
                    path: base_path.join(&file.filename),
                    checksum: Some(download_streamer::Checksum::Sha512(
                        file.hashes.sha512.clone(),
                    )),
                    #[cfg(unix)]
                    executable: false,
                })
            } else {
                log::warn!(
                    "modrinth version id {} has no primary version nor first version. skipping",
                    version.id
                );
                None
            }
        })
        .collect()
}

#[derive(Serialize)]
pub struct UpdateQuery {
    hashes: Vec<String>,
    algorithm: String,
    loaders: Vec<String>,
    game_versions: Vec<String>,
    version_types: Vec<ModrinthVersionType>,
}

const UPDATE_CHECK_URL: &str = "https://api.modrinth.com/v2/version_files/update";

pub async fn check_for_updates(
    paths: Vec<PathBuf>,
    game_version: String,
    loader: Option<Loader>,
    version_types: Vec<ModrinthVersionType>,
    client: &reqwest::Client,
) -> Result<Vec<ModrinthVersion>, Error> {
    let mut hashes: Vec<String> = Vec::new();

    for path in paths.into_iter() {
        let mut file = File::open(path).await?;
        let mut hasher = Sha512::new();
        let mut buf = vec![0u8; 256 * 1024];

        loop {
            let n = file.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }

        let digest = hasher.finalize();
        hashes.push(digest.iter().map(|b| format!("{b:02x}")).collect());
    }

    let query = UpdateQuery {
        hashes,
        algorithm: String::from("sha512"),
        loaders: loader
            .map(|loader| vec![loader.to_string().to_lowercase()])
            .unwrap_or_else(|| Vec::new()),
        game_versions: vec![game_version],
        version_types,
    };

    let updated_versions: Vec<ModrinthVersion> = client
        .post(UPDATE_CHECK_URL)
        .json(&query)
        .send()
        .await?
        .error_for_status()?
        .json::<HashMap<String, ModrinthVersion>>()
        .await?
        .into_values()
        .collect();

    Ok(updated_versions)
}
