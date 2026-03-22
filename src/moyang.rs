use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path};

use crate::downloads::{Batch, BatchLabel, DownloadEntry, DownloadPlan};

// VM here stands for Version Manifest
// main version manifest...

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum VersionType {
    Release,
    Snapshot,
    OldAlpha,
    OldBeta,
}

impl std::fmt::Display for VersionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VersionType::Release => write!(f, "Release"),
            VersionType::Snapshot => write!(f, "Snapshot"),
            VersionType::OldAlpha => write!(f, "Alpha"),
            VersionType::OldBeta => write!(f, "Beta"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LatestVM {
    pub release: String,
    pub snapshot: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionVM {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: VersionType,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionManifest {
    pub latest: LatestVM,
    pub versions: Vec<VersionVM>,
}

// https://piston-meta.mojang.com/mc/game/version_manifest_v2.json
pub(crate) fn fetch_version_manifest() -> anyhow::Result<VersionManifest> {
    Ok(
        ureq::get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
            .call()?
            .body_mut()
            .read_json()?,
    )
}

// Version specific manifest
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct OsRule {
    pub name: Option<String>,
    pub arch: Option<String>,
    /// Regex pattern for OS version matching (e.g. "^10\\.5\\.\\d$")
    pub version: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RuleAction {
    Allow,
    Disallow,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Features {
    pub is_demo_user: Option<bool>,
    pub has_custom_resolution: Option<bool>,
    pub has_quick_plays_support: Option<bool>,
    pub is_quick_play_singleplayer: Option<bool>,
    pub is_quick_play_multiplayer: Option<bool>,
    pub is_quick_play_realms: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Rule {
    pub action: RuleAction,
    pub os: Option<OsRule>,
    pub features: Option<Features>,
}

// arguments

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub(crate) enum ArgumentValue {
    Single(String),
    Multiple(Vec<String>),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub(crate) enum Argument {
    Plain(String),
    Conditional {
        rules: Vec<Rule>,
        value: ArgumentValue,
    },
    Unknown(serde_json::Value),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Arguments {
    pub game: Vec<Argument>,
    pub jvm: Vec<Argument>,
    #[serde(rename = "default-user-jvm")]
    pub default_user_jvm: Option<Vec<Argument>>,
}

// Mojang download entries, not our engine...
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct MojangArtifact {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionDownloads {
    pub client: MojangArtifact,
    pub server: Option<MojangArtifact>,
}

// asset index
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssetIndex {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub total_size: Option<u64>,
    pub url: String,
}

// Java version
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JavaVersion {
    pub component: String, // tuff mojang name
    pub major_version: u32,
}

// Libraries, including pre-1.13 handling
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LibraryArtifact {
    pub path: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LibraryDownloads {
    pub artifact: Option<LibraryArtifact>,
    pub classifiers: Option<HashMap<String, LibraryArtifact>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct ExtractRules {
    pub exclude: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Library {
    pub downloads: Option<LibraryDownloads>,
    pub name: String,
    pub url: Option<String>,
    pub natives: Option<HashMap<String, String>>,
    pub extract: Option<ExtractRules>,
    pub rules: Option<Vec<Rule>>,
}

// logging
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LoggingFile {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LoggingConfig {
    pub argument: String,
    pub file: LoggingFile,
    #[serde(rename = "type")]
    pub log_type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Logging {
    pub client: LoggingConfig,
}

// Finally, the version detail...
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VersionDetail {
    pub arguments: Option<Arguments>,
    #[serde(rename = "minecraftArguments")]
    pub minecraft_arguments: Option<String>,
    pub asset_index: Option<AssetIndex>,
    pub assets: Option<String>,
    pub compliance_level: Option<u32>,
    pub downloads: Option<VersionDownloads>,
    pub id: String,
    #[serde(rename = "inheritsFrom")]
    pub inherits_from: Option<String>,
    pub java_version: Option<JavaVersion>,
    pub libraries: Vec<Library>,
    pub logging: Option<Logging>,
    pub main_class: Option<String>,
    pub minimum_launcher_version: Option<u32>,
    pub release_time: Option<String>,
    pub time: Option<String>,
    #[serde(rename = "type")]
    pub version_type: Option<VersionType>,
}

// asset index
#[derive(Serialize, Deserialize, Debug, Clone)]

pub(crate) struct AssetObject {
    pub hash: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct AssetManifest {
    pub objects: HashMap<String, AssetObject>,
    #[serde(default)]
    pub map_to_resources: bool,
    #[serde(rename = "virtual", default)]
    pub is_virtual: bool,
}

// jvm
// i think it's... uhhh
// https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json

pub(crate) type JavaRuntimeIndex = HashMap<String, HashMap<String, Vec<JavaRuntimeEntry>>>;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct JavaRuntimeEntry {
    pub availability: JavaAvailability,
    pub manifest: MojangArtifact,
    pub version: JavaRuntimeVersion,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct JavaAvailability {
    pub group: u32,
    pub progress: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct JavaRuntimeVersion {
    pub name: String,
    pub released: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct JavaFileManifest {
    pub files: HashMap<String, JavaFileEntry>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct JavaFileEntry {
    #[serde(rename = "type")]
    pub entry_type: String,
    pub executable: Option<bool>,
    pub downloads: Option<JavaFileDownloads>,
    pub target: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct JavaFileDownloads {
    pub raw: MojangArtifact,
    pub lzma: Option<MojangArtifact>,
}

// Here comes the FUNCTIONS!

// "org.lwjgl:lwjgl:2.9.0" -> "org/lwjgl/lwjgl/2.9.0/lwjgl-2.9.0.jar"
fn maven_to_path(name: &str) -> String {
    let parts: Vec<&str> = name.splitn(3, ':').collect();
    let (group, artifact, version) = (parts[0], parts[1], parts[2]);
    format!(
        "{}/{artifact}/{version}/{artifact}-{version}.jar",
        group.replace('.', "/")
    )
}

pub(crate) fn build_download_plan(
    version_url: &str,
    data_path: &Path,
    instance_path: &Path,
) -> anyhow::Result<(DownloadPlan, VersionDetail)> {
    let detail: VersionDetail = ureq::get(version_url)
        .call()
        .context("Failed to GET version manifest")?
        .body_mut()
        .read_json()
        .context("Failed to GET/turn to JSON version manifest")?;

    let lib_entries: Vec<DownloadEntry> = detail
        .libraries
        .iter()
        .filter_map(|lib| {
            if let Some(art) = lib.downloads.as_ref().and_then(|d| d.artifact.as_ref()) {
                Some(DownloadEntry {
                    url: art.url.clone(),
                    path: data_path.join("libraries").join(&art.path),
                    sha1: Some(art.sha1.clone()),
                    size: Some(art.size),
                })
            } else {
                let path = maven_to_path(&lib.name);
                let base = lib
                    .url
                    .as_deref()
                    .unwrap_or("https://libraries.minecraft.net/");
                Some(DownloadEntry {
                    url: format!("{base}{path}"),
                    path: data_path.join("libraries").join(&path),
                    sha1: None,
                    size: None,
                })
            }
        })
        .collect();

    let client = &detail
        .downloads
        .as_ref()
        .context("version has no downloads")?
        .client;
    let client_entry = DownloadEntry {
        url: client.url.clone(),
        path: instance_path.join("client.jar"),
        sha1: Some(client.sha1.clone()),
        size: Some(client.size),
    };

    let ai = detail
        .asset_index
        .as_ref()
        .context("version has no asset index")?;
    let asset_index_entry = DownloadEntry {
        url: ai.url.clone(),
        path: data_path.join(format!("assets/indexes/{}.json", ai.id)),
        sha1: Some(ai.sha1.clone()),
        size: Some(ai.size),
    };

    let manifest: AssetManifest = ureq::get(&ai.url)
        .call()
        .context("Failed to GET asset manifest")?
        .body_mut()
        .read_json()
        .context("Failed to READ json from asset manifest")?;

    let mut asset_entries: Vec<DownloadEntry> = manifest
        .objects
        .values()
        .map(|obj| {
            let prefix = &obj.hash[..2];
            DownloadEntry {
                url: format!(
                    "https://resources.download.minecraft.net/{prefix}/{}",
                    obj.hash
                ),
                path: data_path.join(format!("assets/objects/{prefix}/{}", obj.hash)),
                sha1: Some(obj.hash.clone()),
                size: Some(obj.size),
            }
        })
        .collect();
    asset_entries.insert(0, asset_index_entry);

    let plan = DownloadPlan {
        batches: vec![
            Batch {
                label: BatchLabel::Libraries,
                entries: lib_entries,
                max_parallel: 8,
            },
            Batch {
                label: BatchLabel::Client,
                entries: vec![client_entry],
                max_parallel: 1,
            },
            Batch {
                label: BatchLabel::Assets,
                entries: asset_entries,
                max_parallel: 16,
            },
        ],
    };

    Ok((plan, detail))
}
